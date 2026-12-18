import React from 'react';
import {
  AbsoluteFill,
  Easing,
  interpolate,
  spring,
  useCurrentFrame,
  useVideoConfig,
} from 'remotion';
import {
  SPRING_CONFIGS,
  TURNITIN_COLORS,
  TURNITIN_INTRO_TIMELINE,
} from './motionSpec';

const RING_RADIUS = 56;
const RING_CIRCUMFERENCE = 2 * Math.PI * RING_RADIUS;

export const TurnitinIntro: React.FC<{ logoSrc?: string }> = ({
  logoSrc = '../../assets/dark.webp',
}) => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();

  const emblemIn = spring({
    frame,
    fps,
    config: SPRING_CONFIGS.emblem,
  });

  const ringProgress = interpolate(
    frame,
    [TURNITIN_INTRO_TIMELINE.jokiinEnter, TURNITIN_INTRO_TIMELINE.ringEnd],
    [0, 1],
    {
      extrapolateLeft: 'clamp',
      extrapolateRight: 'clamp',
      easing: Easing.out(Easing.cubic),
    }
  );

  const bridgeProgress = interpolate(
    frame,
    [TURNITIN_INTRO_TIMELINE.bridgeStart, TURNITIN_INTRO_TIMELINE.bridgeEnd],
    [0, 1],
    {
      extrapolateLeft: 'clamp',
      extrapolateRight: 'clamp',
      easing: Easing.inOut(Easing.cubic),
    }
  );

  const turnitinIn = spring({
    frame: Math.max(0, frame - TURNITIN_INTRO_TIMELINE.turnitinStart),
    fps,
    config: SPRING_CONFIGS.wordmark,
  });

  const barProgress = interpolate(
    frame,
    [TURNITIN_INTRO_TIMELINE.barStart, TURNITIN_INTRO_TIMELINE.barEnd],
    [0, 1],
    {
      extrapolateLeft: 'clamp',
      extrapolateRight: 'clamp',
      easing: Easing.inOut(Easing.cubic),
    }
  );

  const outro = spring({
    frame: Math.max(0, frame - TURNITIN_INTRO_TIMELINE.exitStart),
    fps,
    config: SPRING_CONFIGS.outro,
  });

  const jokiinOpacity = interpolate(frame, [0, 22, 128, 162], [0, 1, 1, 0], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
  });

  const stageScale = interpolate(outro, [0, 1], [1, 1.04]);
  const stageOpacity = interpolate(outro, [0, 1], [1, 0]);

  return (
    <AbsoluteFill
      style={{
        backgroundColor: TURNITIN_COLORS.bg,
        backgroundImage: `radial-gradient(ellipse at 50% 52%, ${TURNITIN_COLORS.glow}, transparent 62%)`,
        justifyContent: 'center',
        alignItems: 'center',
        fontFamily: 'Jakarta, sans-serif',
      }}
    >
      <div
        style={{
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          gap: 22,
          transform: `scale(${stageScale})`,
          opacity: stageOpacity,
        }}
      >
        <div
          style={{
            position: 'relative',
            width: 132,
            height: 132,
            display: 'grid',
            placeItems: 'center',
            transform: `scale(${interpolate(emblemIn, [0, 1], [0.76, 1])})`,
          }}
        >
          <svg
            width={132}
            height={132}
            viewBox="0 0 132 132"
            style={{ position: 'absolute', inset: 0 }}
          >
            <circle
              cx={66}
              cy={66}
              r={RING_RADIUS}
              fill="none"
              stroke={TURNITIN_COLORS.track}
              strokeWidth={2.5}
            />
            <circle
              cx={66}
              cy={66}
              r={RING_RADIUS}
              fill="none"
              stroke={TURNITIN_COLORS.emerald}
              strokeWidth={3}
              strokeLinecap="round"
              strokeDasharray={RING_CIRCUMFERENCE}
              strokeDashoffset={RING_CIRCUMFERENCE * (1 - ringProgress)}
              transform="rotate(-90 66 66)"
            />
          </svg>
          <div
            style={{
              width: 92,
              height: 92,
              borderRadius: 26,
              backgroundColor: TURNITIN_COLORS.surface,
              border: '1px solid rgba(255,255,255,0.1)',
              display: 'grid',
              placeItems: 'center',
            }}
          >
            <img
              src={logoSrc}
              alt="JOKI.IN"
              style={{ width: 66, height: 30, objectFit: 'contain' }}
            />
          </div>
        </div>

        <div
          style={{
            position: 'relative',
            height: 76,
            minWidth: 360,
            display: 'grid',
            placeItems: 'center',
            textAlign: 'center',
          }}
        >
          <div
            style={{
              position: 'absolute',
              opacity: jokiinOpacity,
              transform: `translateY(${interpolate(bridgeProgress, [0, 1], [0, -18])}px)`,
              color: TURNITIN_COLORS.ink,
              fontSize: 38,
              fontWeight: 800,
              letterSpacing: '-0.04em',
            }}
          >
            JOKI.IN
          </div>
          <div
            style={{
              position: 'absolute',
              opacity: interpolate(turnitinIn, [0, 0.7], [0, 1], {
                extrapolateRight: 'clamp',
              }),
              transform: `translateY(${interpolate(turnitinIn, [0, 1], [20, 0])}px)`,
              color: TURNITIN_COLORS.ink,
              fontSize: 36,
              fontWeight: 800,
              letterSpacing: '-0.04em',
            }}
          >
            Cek Turnitin{' '}
            <span
              style={{
                fontFamily: 'Fraunces, Georgia, serif',
                fontStyle: 'italic',
                fontWeight: 600,
                color: TURNITIN_COLORS.mint,
              }}
            >
              Gratis
            </span>
          </div>
        </div>

        <div
          style={{
            width: 196,
            height: 3,
            borderRadius: 999,
            backgroundColor: TURNITIN_COLORS.track,
            overflow: 'hidden',
          }}
        >
          <div
            style={{
              width: '100%',
              height: '100%',
              background: `linear-gradient(90deg, ${TURNITIN_COLORS.emerald}, ${TURNITIN_COLORS.gold})`,
              transformOrigin: 'left center',
              transform: `scaleX(${barProgress})`,
            }}
          />
        </div>
      </div>
    </AbsoluteFill>
  );
};
