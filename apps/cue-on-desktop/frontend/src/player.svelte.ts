// One shared audio element: only one track plays at a time. Files load through Tauri's asset protocol.
export const player = $state({ path: '', playing: false, time: 0, duration: 0 });

let audio: HTMLAudioElement | undefined;
let pending: number | null = null; // fraction to seek to once the metadata is known

const el = () => {
  if (audio) return audio;
  const a = (audio = new Audio());
  a.onplay = () => (player.playing = true);
  a.onpause = a.onended = () => (player.playing = false);
  a.ontimeupdate = () => (player.time = a.currentTime);
  a.onloadedmetadata = () => {
    player.duration = a.duration;
    if (pending !== null) a.currentTime = pending * a.duration;
    pending = null;
  };
  return a;
};

const load = (a: HTMLAudioElement, path: string) => {
  a.src = window.__TAURI_INTERNALS__.convertFileSrc(path, 'asset');
  player.path = path;
  player.time = player.duration = 0;
};

export function toggle(path: string) {
  const a = el();
  if (player.path !== path) load(a, path);
  if (a.paused) a.play().catch(() => (player.playing = false));
  else a.pause();
}

/** Seeks the track to a 0..1 fraction, loading it first when another track is loaded. */
export function seek(path: string, fraction: number) {
  const a = el();
  if (player.path !== path) {
    load(a, path);
    pending = fraction;
  } else if (a.duration) a.currentTime = fraction * a.duration;
}
