import { View } from "nsh";
import { CanaryProgress } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1191 CanaryProgress: a canary release under watch: the traffic steps with the one reached, the share on the canary now, its error rate beside the baseline's, and keys to promote or abort. */
export function Demo() {
  return (
    <View class="gap-6">
      <CanaryProgress steps={sample.canary_steps} reached={1} share={25} errors={sample.canary_errors} />
      <CanaryProgress steps={sample.canary_steps} reached={2} share={50} errors={sample.canary_errors} variant="numbered" />
    </View>
  );
}
