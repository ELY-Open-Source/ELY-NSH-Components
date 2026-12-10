import { View } from "nsh";
import { GraphicsSettings } from "ely/game";
import { sample } from "../samples/game";

/** 2096 GraphicsSettings: graphics settings: a quality preset, render scale and field of view on sliders, the effects to turn on, a frame cap, and an apply key. */
export function Demo() {
  return (
    <View class="gap-6">
      <GraphicsSettings preset={2} scale={85} fov={90} effects={sample.effects_on} />
      <GraphicsSettings preset={0} scale={60} fov={75} variant="solid" />
    </View>
  );
}
