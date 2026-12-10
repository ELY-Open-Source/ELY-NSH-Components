import { View } from "nsh";
import { VacationMode } from "ely/home";
import { sample } from "../samples/home";

/** 1591 VacationMode: vacation mode: a power key, the dates away, and what the home does meanwhile. */
export function Demo() {
  return (
    <View class="gap-6">
      <VacationMode checked dates="2026-12-20/2027-01-03" chosen={sample.vacation_chosen} />
      <VacationMode dates="2027-02-10/2027-02-17" chosen={[]} variant="card" />
    </View>
  );
}
