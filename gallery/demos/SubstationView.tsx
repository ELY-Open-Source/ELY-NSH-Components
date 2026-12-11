import { View } from "nsh";
import { SubstationView } from "ely/energy";
import { sample } from "../samples/energy";

/** 2300 SubstationView: a substation at a glance: its readings in a strip and its bays and equipment in an outline to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <SubstationView name={sample.substation} readings={sample.substation_readings} rows={sample.substation_rows} depths={[0, 1, 1, 0, 1]} />
      <SubstationView name={sample.substation} readings={sample.substation_readings} rows={sample.substation_rows} depths={[0, 1, 1, 0, 1]} variant="outline" />
    </View>
  );
}
