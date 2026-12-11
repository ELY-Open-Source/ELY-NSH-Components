import { View } from "nsh";
import { CaseFile } from "ely/gov";
import { sample } from "../samples/gov";

/** 2493 CaseFile: a case file: the case's fields by section in an inspector, and the attached documents to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <CaseFile case="C-2026-1187 Burglary" counts={[3, 2, 2]} fields={sample.case_fields} values={sample.case_values} files={sample.case_files} sizes={[240000, 1820000, 56000]} />
      <CaseFile case="C-2026-1187 Burglary" counts={[3, 2, 2]} fields={sample.case_fields} values={sample.case_values} files={sample.case_files} sizes={[240000, 1820000, 56000]} variant="flush" />
    </View>
  );
}
