export const MOTION_FPS = 60;
export const INTRO_DURATION_FRAMES = 300; // 5.0 seconds @ 60fps

export const TURNITIN_COLORS = {
  bg: '#0b0d0f',
  surface: '#14191c',
  emerald: '#25c77a',
  mint: '#7df0b5',
  gold: '#efd095',
  ink: '#faf9f4',
  muted: '#b8c1c4',
  track: 'rgba(255, 255, 255, 0.14)',
  glow: '#0d352a',
} as const;

export const SPRING_CONFIGS = {
  emblem: { damping: 16, stiffness: 210, mass: 0.82 },
  wordmark: { damping: 20, stiffness: 185, mass: 0.8 },
  bridge: { damping: 18, stiffness: 170, mass: 0.9 },
  outro: { damping: 24, stiffness: 230, mass: 0.78, overshootClamping: true },
} as const;

// 5 seconds @ 60fps = 300 frames
export const TURNITIN_INTRO_TIMELINE = {
  durationInFrames: INTRO_DURATION_FRAMES,
  jokiinEnter: 0,
  ringEnd: 110,
  bridgeStart: 84,   // 1.4s
  bridgeEnd: 174,    // 2.9s
  turnitinStart: 150,// 2.5s
  barStart: 0,
  barEnd: 262,       // 4.37s
  exitStart: 258,    // 4.3s
  exitEnd: 300,      // 5.0s
} as const;
