import { View } from "nsh";
import { SignInCard } from "ely/saas";
import { sample } from "../samples/saas";

/** 1045 SignInCard: signing in to a product: its mark, the id and password with keep-signed-in and a forgotten-password link, and a way to create an account instead. */
export function Demo() {
  return (
    <View class="gap-6">
      <SignInCard brand={sample.brand} error="" loading={false} />
      <SignInCard brand={sample.brand} error={sample.sign_in_error} loading={false} variant="bare" />
    </View>
  );
}
