import { View } from "nsh";
import { SignUpCard } from "ely/saas";
import { sample } from "../samples/saas";

/** 1048 SignUpCard: creating an account: what the trial includes on an ink panel beside the name, email and password with a strength meter, and a way to sign in instead. */
export function Demo() {
  return (
    <View class="gap-6">
      <SignUpCard brand={sample.brand} perks={sample.perks} />
      <SignUpCard brand={sample.brand} perks={sample.perks} variant="bare" />
    </View>
  );
}
