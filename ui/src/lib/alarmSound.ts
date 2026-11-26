export type BuiltinAlarmTone = 'classic_alarm' | 'urgent_pulse' | 'gentle_bell';

export const BUILTIN_ALARM_TONES: readonly BuiltinAlarmTone[] = [
  'classic_alarm',
  'urgent_pulse',
  'gentle_bell',
];

let audioCtx: AudioContext | null = null;
let loopTimer: number | null = null;
let previewTimeout: number | null = null;

function ensureContext(): AudioContext | null {
  if (typeof window === 'undefined') return null;
  const Ctor =
    window.AudioContext ||
    (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
  if (!Ctor) return null;
  if (!audioCtx || audioCtx.state === 'closed') {
    audioCtx = new Ctor();
  }
  if (audioCtx.state === 'suspended') {
    void audioCtx.resume();
  }
  return audioCtx;
}

function playBeep(
  ctx: AudioContext,
  startOffsetSec: number,
  durationSec: number,
  freqHz: number,
  type: OscillatorType,
  peakGain: number,
) {
  const now = ctx.currentTime + startOffsetSec;
  const osc = ctx.createOscillator();
  const gain = ctx.createGain();
  osc.type = type;
  osc.frequency.setValueAtTime(freqHz, now);

  gain.gain.setValueAtTime(0.0001, now);
  gain.gain.exponentialRampToValueAtTime(peakGain, now + 0.015);
  gain.gain.exponentialRampToValueAtTime(0.0001, now + durationSec);

  osc.connect(gain);
  gain.connect(ctx.destination);
  osc.start(now);
  osc.stop(now + durationSec + 0.02);
}

function playPatternOnce(tone: BuiltinAlarmTone) {
  const ctx = ensureContext();
  if (!ctx) return;

  if (tone === 'urgent_pulse') {
    playBeep(ctx, 0.0, 0.16, 1046.5, 'square', 0.22);
    playBeep(ctx, 0.2, 0.16, 1318.5, 'square', 0.22);
    playBeep(ctx, 0.4, 0.16, 1046.5, 'square', 0.22);
    playBeep(ctx, 0.6, 0.24, 1568.0, 'square', 0.24);
  } else if (tone === 'gentle_bell') {
    playBeep(ctx, 0.0, 0.35, 523.25, 'sine', 0.28);
    playBeep(ctx, 0.26, 0.38, 659.25, 'sine', 0.28);
    playBeep(ctx, 0.54, 0.55, 783.99, 'sine', 0.3);
  } else {
    // classic_alarm: clear 4-beep alarm clock cadence
    playBeep(ctx, 0.0, 0.14, 880, 'triangle', 0.32);
    playBeep(ctx, 0.19, 0.14, 880, 'triangle', 0.32);
    playBeep(ctx, 0.38, 0.14, 1174.66, 'triangle', 0.34);
    playBeep(ctx, 0.57, 0.18, 1174.66, 'triangle', 0.34);
  }
}

export function normalizeBuiltinTone(uriOrId: string): BuiltinAlarmTone {
  if (uriOrId === 'urgent_pulse' || uriOrId === 'gentle_bell' || uriOrId === 'classic_alarm') {
    return uriOrId;
  }
  return 'classic_alarm';
}

export function startLoopingAlarmTone(uriOrId: string): void {
  stopAlarmTone();
  const tone = normalizeBuiltinTone(uriOrId);
  playPatternOnce(tone);
  loopTimer = window.setInterval(() => {
    playPatternOnce(tone);
  }, 1450);
}

export function previewAlarmTone(uriOrId: string, onDone?: () => void): void {
  stopAlarmTone();
  const tone = normalizeBuiltinTone(uriOrId);
  playPatternOnce(tone);
  previewTimeout = window.setTimeout(() => {
    previewTimeout = null;
    onDone?.();
  }, 1250);
}

export function stopAlarmTone(): void {
  if (loopTimer !== null) {
    window.clearInterval(loopTimer);
    loopTimer = null;
  }
  if (previewTimeout !== null) {
    window.clearTimeout(previewTimeout);
    previewTimeout = null;
  }
}
