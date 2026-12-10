import { View } from "nsh";
import { ImagingReportEditor } from "ely/medical";
import { sample } from "../samples/medical";

/** 0884 ImagingReportEditor: writing an imaging report: a template picked to start from, the report in Markdown with a preview, normal findings dropped in from chips, and a key to finalise. */
export function Demo() {
  return (
    <View class="gap-6">
      <ImagingReportEditor templates={sample.report_templates} bodies={sample.report_bodies} phrases={sample.report_phrases} />
      <ImagingReportEditor templates={sample.report_templates} bodies={sample.report_bodies} phrases={sample.report_phrases} variant="tabs" size="small" />
    </View>
  );
}
