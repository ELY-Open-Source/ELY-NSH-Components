import { View } from "nsh";
import { PhaserPanel } from "ely/audio";

/** 1358 PhaserPanel: a phaser: rate and depth on one pad, the number of stages, and the feedback as a ring of lamps. */
export function Demo() {
  return (
    <View class="gap-6">
      <PhaserPanel motion={[0.3, 0.6]} stages={1} feedback={0.5} />
      <PhaserPanel motion={[0.7, 0.9]} stages={3} feedback={0.8} variant="scope" />
    </View>
  );
}
