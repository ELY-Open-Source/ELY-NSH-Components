import { View } from "nsh";
import { TestResultsTable } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1184 TestResultsTable: a test run's results: a donut of passed, failed and skipped, a strip to show one result with its count, and the tests with suite, result and time. */
export function Demo() {
  return (
    <View class="gap-6">
      <TestResultsTable tests={sample.tests} suites={sample.test_suites} results={sample.test_results} millis={sample.test_millis} />
      <TestResultsTable tests={sample.tests} suites={sample.test_suites} results={sample.test_results} millis={sample.test_millis} variant="pie" />
    </View>
  );
}
