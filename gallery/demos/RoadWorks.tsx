import { View } from "nsh";
import { RoadWorks } from "ely/gov";
import { sample } from "../samples/gov";

/** 2483 RoadWorks: road works: a notice of works closing roads now, and every job on a timeline with its dates and detour. */
export function Demo() {
  return (
    <View class="gap-6">
      <RoadWorks works={sample.works} dates={sample.work_dates} detours={sample.detours} current={1} closures={2} />
      <RoadWorks works={sample.works} dates={sample.work_dates} detours={sample.detours} current={1} closures={0} variant="ledger" />
    </View>
  );
}
