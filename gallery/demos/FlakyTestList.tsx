import { View } from "nsh";
import { FlakyTestList } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1185 FlakyTestList: tests that pass and fail at random: their flake rates as bars, the tests with rate and last flake, and a confirm to quarantine the chosen one. */
export function Demo() {
  return (
    <View class="gap-6">
      <FlakyTestList tests={sample.flaky_tests} rates={sample.flaky_rates} lasts={sample.flaky_lasts} />
      <FlakyTestList tests={sample.flaky_tests} rates={sample.flaky_rates} lasts={sample.flaky_lasts} variant="index" />
    </View>
  );
}
