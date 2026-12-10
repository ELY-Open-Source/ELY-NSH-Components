import { View } from "nsh";
import { SessionManager } from "ely/saas";
import { sample } from "../samples/saas";

/** 1096 SessionManager: where an account is signed in: each device with its place and last activity, this one tagged, a revoke key that asks first, and a key to sign out everywhere else. */
export function Demo() {
  return (
    <View class="gap-6">
      <SessionManager devices={sample.devices} places={sample.places} times={sample.activity_times} current={0} />
      <SessionManager devices={sample.devices} places={sample.places} times={sample.activity_times} current={1} variant="index" />
    </View>
  );
}
