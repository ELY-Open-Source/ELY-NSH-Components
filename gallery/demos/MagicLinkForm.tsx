import { View } from "nsh";
import { MagicLinkForm } from "ely/saas";
import { sample } from "../samples/saas";

/** 1047 MagicLinkForm: a password-free sign-in: the email to send a one-time link to, a status line that turns to check-your-inbox once sent, and a way back to the password. */
export function Demo() {
  return (
    <View class="gap-6">
      <MagicLinkForm email="" loading={false} />
      <MagicLinkForm email={sample.email} loading={false} variant="bare" size="large" />
    </View>
  );
}
