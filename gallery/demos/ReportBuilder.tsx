import { View } from "nsh";
import { ReportBuilder } from "ely/saas";
import { sample } from "../samples/saas";

/** 1077 ReportBuilder: building a report: the field to group by, the figures to show as chips, the rules rows must meet, and a bar preview beside them. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReportBuilder fields={sample.report_fields} metrics={sample.metrics} ticks={sample.plans} values={sample.report_values} />
      <ReportBuilder fields={sample.report_fields} metrics={sample.metrics} ticks={sample.plans} values={sample.report_values} variant="stacked" />
    </View>
  );
}
