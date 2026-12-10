import { View } from "nsh";
import { OperatorLogin } from "ely/industry";
import { sample } from "../samples/industry";

/** 2229 OperatorLogin: signing on at a station: the station, operator number and PIN, the reason when it fails, and a badge scan instead. */
export function Demo() {
  return (
    <View class="gap-6">
      <OperatorLogin station="Weld 2" />
      <OperatorLogin station="Inspect 1" error={sample.login_error} variant="bare" />
    </View>
  );
}
