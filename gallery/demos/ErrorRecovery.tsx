import { View } from "nsh";
import { ErrorRecovery } from "ely/ai";
import { sample } from "../samples/ai";

/** 2562 ErrorRecovery: an error the agent cannot get past: what went wrong and its code, the ways to go on, and a key to go on that way. */
export function Demo() {
  return (
    <View class="gap-6">
      <ErrorRecovery error={sample.recover_error} code="HTTP 403" />
      <ErrorRecovery error={sample.recover_error_2} code="E_RATE_LIMIT" variant="card" />
    </View>
  );
}
