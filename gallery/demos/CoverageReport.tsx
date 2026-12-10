import { View } from "nsh";
import { CoverageReport } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1186 CoverageReport: how much code the tests reach: the total on a gauge, the change against the base branch, and the folders and files with their lines and coverage. */
export function Demo() {
  return (
    <View class="gap-6">
      <CoverageReport files={sample.cover_files} depths={sample.cover_depths} lines={sample.cover_lines} covered={sample.cover_hits} base={78.4} />
      <CoverageReport files={sample.cover_files} depths={sample.cover_depths} lines={sample.cover_lines} covered={sample.cover_hits} base={78.4} variant="meter" />
    </View>
  );
}
