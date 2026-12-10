import { View } from "nsh";
import { ZoneUtilization } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0740 ZoneUtilization: how full each zone is as stacked bars of used and free space, with the whole site's use on a gauge. */
export function Demo() {
  return (
    <View class="gap-6">
      <ZoneUtilization zones={sample.zones} used={[410, 128, 96, 52]} capacity={[480, 160, 200, 60]} />
      <ZoneUtilization zones={sample.zones} used={[410, 128, 96, 52]} capacity={[480, 160, 200, 60]} variant="meter" />
    </View>
  );
}
