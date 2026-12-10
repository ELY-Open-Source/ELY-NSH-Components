import { View } from "nsh";
import { ParentReport } from "ely/education";
import { sample } from "../samples/education";

/** 1039 ParentReport: a term report for a family: the student and term, the grade in each subject with effort, attendance on a gauge, the teacher's comment, and keys to download it or confirm it was read. */
export function Demo() {
  return (
    <View class="gap-6">
      <ParentReport student={sample.spot_name} term={sample.terms[0]} rows={sample.report_rows} attendance={96} comment={sample.report_comment} teacher={sample.class_names[0]} />
      <ParentReport student={sample.spot_name} term={sample.terms[0]} rows={sample.report_rows} attendance={88} comment={sample.report_comment} teacher={sample.class_names[0]} variant="meter" />
    </View>
  );
}
