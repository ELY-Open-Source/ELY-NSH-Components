import { View } from "nsh";
import { GuestCheckoutForm } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0640 GuestCheckoutForm: checking out without an account: an email for the receipt, a tick that opens a password box to make an account of it, or a sign-in link. */
export function Demo() {
  return (
    <View class="gap-6">
      <GuestCheckoutForm email={sample.email} />
      <GuestCheckoutForm error={sample.email_error} variant="bare" />
    </View>
  );
}
