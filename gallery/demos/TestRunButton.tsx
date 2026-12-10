import { View } from "nsh";
import { TestRunButton } from "ely/home";

/** 1589 TestRunButton: a key to try an automation now, busy while it runs, with whether the last try passed. */
export function Demo() {
  return (
    <View class="gap-6">
      <TestRunButton done result="Porch light turned on in 0.4 s" />
      <TestRunButton result="Lock did not answer" variant="primary" />
    </View>
  );
}
