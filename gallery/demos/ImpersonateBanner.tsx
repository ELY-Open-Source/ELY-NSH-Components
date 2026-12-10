import { View } from "nsh";
import { ImpersonateBanner } from "ely/saas";
import { sample } from "../samples/saas";

/** 1098 ImpersonateBanner: a support agent signed in as a customer: a banner naming who is being viewed, the time left before the session ends, and a key to go back. */
export function Demo() {
  return (
    <View class="gap-6">
      <ImpersonateBanner name={sample.people[0]} until={Date.now() + 1800000} />
      <ImpersonateBanner name={sample.people[1]} until={Date.now() + 600000} variant="info" />
    </View>
  );
}
