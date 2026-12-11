import { View } from "nsh";
import { HousingApplication } from "ely/gov";
import { sample } from "../samples/gov";

/** 2518 HousingApplication: applying for public housing: the household and income, the kind of housing wanted, then a declaration, each in a section that opens in turn. */
export function Demo() {
  return (
    <View class="gap-6">
      <HousingApplication kinds={sample.housing_kinds} />
      <HousingApplication kinds={sample.housing_kinds} variant="card" />
    </View>
  );
}
