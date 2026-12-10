import { View } from "nsh";
import { ChargerOnRoute } from "ely/car";
import { sample } from "../samples/car";

/** 1646 ChargerOnRoute: the chargers along the route on a rail, each with when the car reaches it and its power and free bays. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChargerOnRoute names={sample.charger_names} reach={sample.charger_reach} details={sample.charger_details} next={0} />
      <ChargerOnRoute names={sample.charger_names} reach={sample.charger_reach} details={sample.charger_details} next={1} variant="ledger" />
    </View>
  );
}
