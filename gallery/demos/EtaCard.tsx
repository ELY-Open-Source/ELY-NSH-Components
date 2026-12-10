import { View } from "nsh";
import { EtaCard } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0708 EtaCard: when a parcel arrives: a countdown to it, the delivery window, how sure the estimate is as a bar and the leg it is on as stops. */
export function Demo() {
  return (
    <View class="gap-6">
      <EtaCard target={Date.now() + 5 * 3600e3} window={sample.window} confidence={0.82} stage={2} />
      <EtaCard target={Date.now() + 26 * 3600e3} window={sample.window} confidence={0.55} stage={1} variant="inline" size="small" />
    </View>
  );
}
