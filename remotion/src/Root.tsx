import React from 'react';
import { Composition } from 'remotion';
import { TurnitinIntro } from './TurnitinIntro';
import { INTRO_DURATION_FRAMES, MOTION_FPS } from './motionSpec';

export const RemotionRoot: React.FC = () => {
  return (
    <Composition
      id="TurnitinIntro"
      component={TurnitinIntro}
      durationInFrames={INTRO_DURATION_FRAMES}
      fps={MOTION_FPS}
      width={1280}
      height={720}
    />
  );
};
