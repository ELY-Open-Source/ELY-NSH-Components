import { View } from "nsh";
import { BuildingInfo } from "ely/gov";
import { sample } from "../samples/gov";

/** 2445 BuildingInfo: a building's record: its photo, name and address, its key facts, and tabs for owners, inspections and permits. */
export function Demo() {
  return (
    <View class="gap-6">
      <BuildingInfo name="Harbor Tower" address="8 Quay St" photo="asset:/gallery/assets/take2.png" facts={sample.building_facts} records={sample.building_records} />
      <BuildingInfo name="Harbor Tower" address="8 Quay St" photo="asset:/gallery/assets/take2.png" facts={sample.building_facts} records={sample.building_records} variant="ink" />
    </View>
  );
}
