import { View } from "nsh";
import { AudienceRetention } from "ely/media";
import { sample } from "../samples/media";

/** 2023 AudienceRetention: how long viewers stay: the share still watching across the video as a trace against the channel's usual, with the average view length. */
export function Demo() {
  return (
    <View class="gap-6">
      <AudienceRetention ticks={sample.retention_ticks} retention={[100, 82, 70, 64, 58, 51, 40]} usual={[100, 76, 62, 55, 50, 44, 35]} average="4:12" />
      <AudienceRetention ticks={sample.retention_ticks} retention={[100, 74, 60, 52, 47, 41, 30]} usual={[100, 76, 62, 55, 50, 44, 35]} average="3:20" variant="area" />
    </View>
  );
}
