import { View } from "nsh";
import { BlameView } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1162 BlameView: who last touched each line: the file's lines under sticky commit bands, each band a commit with its author and age, and a tally of commits and lines. */
export function Demo() {
  return (
    <View class="gap-6">
      <BlameView commits={sample.blame_commits} counts={sample.blame_counts} lines={sample.blame_lines} />
      <BlameView commits={sample.blame_commits} counts={sample.blame_counts} lines={sample.blame_lines} variant="rule" />
    </View>
  );
}
