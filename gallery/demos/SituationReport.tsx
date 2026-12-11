import { View } from "nsh";
import { SituationReport } from "ely/gov";
import { sample } from "../samples/gov";

/** 2464 SituationReport: a situation report: its title and issue time, the headline figures, its sections as tabs, and a key to export it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SituationReport title={sample.report_title} issued="Dec 9 18:00" items={sample.report_items} values={sample.report_values} sections={sample.report_sections} texts={sample.report_texts} />
      <SituationReport title={sample.report_title} issued="Dec 9 18:00" items={sample.report_items} values={sample.report_values} sections={sample.report_sections} texts={sample.report_texts} variant="folder" />
    </View>
  );
}
