import { View } from "nsh";
import { SidechainRouting } from "ely/audio";
import { sample } from "../samples/audio";

/** 1305 SidechainRouting: what keys a compressor from another track: the source track, a filter on the key signal, the key's level, and a key to listen to it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SidechainRouting sources={sample.mix_channels} filter={100} level={0.7} />
      <SidechainRouting sources={sample.mix_channels} source={2} filter={60} level={0.4} variant="ink" />
    </View>
  );
}
