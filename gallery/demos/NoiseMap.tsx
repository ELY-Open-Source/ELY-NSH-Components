import { View } from "nsh";
import { NoiseMap } from "ely/gov";
import { sample } from "../samples/gov";

/** 2444 NoiseMap: noise at the monitoring sites: the sites as tabs with their level, the chosen site's level on a lamp bar, and its day against the limit. */
export function Demo() {
  return (
    <View class="gap-6">
      <NoiseMap sites={sample.noise_sites} levels={[48, 71, 55, 62]} history={sample.noise_history} hours={sample.hours} limit={65} />
      <NoiseMap sites={sample.noise_sites} levels={[48, 71, 55, 62]} history={sample.noise_history} hours={sample.hours} limit={65} variant="dot" />
    </View>
  );
}
