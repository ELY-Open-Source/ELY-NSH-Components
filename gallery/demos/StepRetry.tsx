import { View } from "nsh";
import { StepRetry } from "ely/ai";
import { sample } from "../samples/ai";

/** 2554 StepRetry: a failed step: the step and its error, the attempts made of the most allowed, a retry key that asks first, and a key to skip it. */
export function Demo() {
  return (
    <View class="gap-6">
      <StepRetry step={sample.retry_step} error={sample.retry_error} attempt={1} max={3} />
      <StepRetry step={sample.retry_step} error={sample.retry_error} attempt={3} max={3} variant="plain" />
    </View>
  );
}
