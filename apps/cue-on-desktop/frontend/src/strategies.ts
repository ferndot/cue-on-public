// One line per built-in strategy, from the comment at the top of its file in crates/cue-on-strategy/builtin.
const DESCRIPTIONS: Record<string, string> = {
  'grid-8-bar': 'Hot cues every 8 bars on bars 1 to 57.',
  'intro-drop-outro': 'Hot cues on bars 1, 33 and 97 from the first downbeat.',
  'intro-loop': 'An 8-bar saved loop from the first downbeat, in loop slot A.',
  'mik-style': 'Eight hot cues on bars 1, 9, 17, 33, 49, 65, 97 and 129.',
  'mix-points': 'A hot cue on the first downbeat and a memory cue 32 bars before the end.',
  'phrases-16': 'Hot cues on bars 1, 17, 33 and 49 from the first downbeat.',
};
export const describe = (strategy: string) => DESCRIPTIONS[strategy] ?? '';
