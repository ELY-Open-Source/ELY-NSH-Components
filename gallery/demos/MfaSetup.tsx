import { View } from "nsh";
import { MfaSetup } from "ely/saas";
import { sample } from "../samples/saas";

/** 1051 MfaSetup: turning on two-step sign-in: a QR code and the secret to type by hand, the first six-digit code to prove the app works, then recovery codes to keep. */
export function Demo() {
  return (
    <View class="gap-6">
      <MfaSetup account={sample.email} secret={sample.mfa_secret} codes={sample.recovery_codes} />
      <MfaSetup account={sample.email} secret={sample.mfa_secret} codes={sample.recovery_codes} variant="numbered" size="large" />
    </View>
  );
}
