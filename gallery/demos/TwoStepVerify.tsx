import { View } from "nsh";
import { TwoStepVerify } from "ely/social";
import { sample } from "../samples/social";

/** 1955 TwoStepVerify: turning on two-step sign-in: the method, the code to scan with its key written out, the six digits to confirm, then the backup codes. */
export function Demo() {
  return (
    <View class="gap-6">
      <TwoStepVerify secret={sample.totp_secret} codes={sample.backup_codes} invalid={false} />
      <TwoStepVerify secret={sample.totp_secret} codes={sample.backup_codes} invalid={true} variant="pin" />
    </View>
  );
}
