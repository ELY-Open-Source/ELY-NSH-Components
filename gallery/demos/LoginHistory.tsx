import { View } from "nsh";
import { LoginHistory } from "ely/banking";
import { sample } from "../samples/banking";

/** 0580 LoginHistory: sign-ins and security changes on a filtered log, earlier entries loaded on request, the account secured if one looks wrong. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoginHistory devices={sample.login_devices} events={sample.login_events} kinds={sample.login_kinds} times={sample.login_times} />
      <LoginHistory devices={sample.login_devices} events={sample.login_events} kinds={sample.login_kinds} times={sample.login_times} variant="lines" />
    </View>
  );
}
