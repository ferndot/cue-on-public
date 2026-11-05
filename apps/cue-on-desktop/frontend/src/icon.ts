import { setWindowIcon } from './api';
import { ACCENTS, type Accent } from './appearance';

const SIZE = 128;

/** Light theme inverts the plate so the icon stays visible on light taskbars. */
export const iconColors = (dark: boolean, accent: Accent) =>
  dark ? { plate: ACCENTS[accent], mark: '#121019' } : { plate: '#121019', mark: ACCENTS[accent] };

// Same bars as the sidebar logo, drawn on a 30px grid.
function render(dark: boolean, accent: Accent): number[] {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = SIZE;
  const ctx = canvas.getContext('2d')!;
  const { plate, mark } = iconColors(dark, accent);
  const s = SIZE / 30;
  ctx.fillStyle = plate;
  ctx.beginPath();
  ctx.roundRect(0, 0, SIZE, SIZE, 9 * s);
  ctx.fill();
  ctx.strokeStyle = mark;
  ctx.lineWidth = 3 * s;
  ctx.lineCap = 'round';
  for (const [x, top] of [[9, 9], [15, 13], [21, 7]]) {
    ctx.beginPath();
    ctx.moveTo(x * s, 21 * s);
    ctx.lineTo(x * s, top * s);
    ctx.stroke();
  }
  return Array.from(ctx.getImageData(0, 0, SIZE, SIZE).data);
}

/** Outside Tauri (browser preview, tests) there is no window to set, so failures are ignored. */
export const syncWindowIcon = (dark: boolean, accent: Accent) =>
  setWindowIcon(render(dark, accent), SIZE, SIZE).catch(() => {});
