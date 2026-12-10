import { View } from "nsh";
import { ChargerDetail } from "ely/car";
import { sample } from "../samples/car";

/** 1696 ChargerDetail: one charging site: its name and address, how drivers rate it, its connectors with power and state, and a key to go there. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChargerDetail name={sample.site_name} address={sample.site_address} rating={4} connectors={sample.site_connectors} />
      <ChargerDetail name={sample.site_name} address={sample.site_address} rating={3} connectors={sample.site_connectors} variant="rail" />
    </View>
  );
}
