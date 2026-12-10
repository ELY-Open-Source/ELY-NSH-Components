import { signal, View } from "nsh";
import { TwoFactorPrompt } from "ely/finance";
import { Button } from "ely/ui";
import { sample } from "../samples/finance";

/** 0467 TwoFactorPrompt: a one-time code asked for in a dialog, six cells filling as it is typed; a new code can be sent once the timer runs out. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.sign_in} onPress={() => open.set(true)} />
      <TwoFactorPrompt open={open()} destination={sample.phone_masked} resend={Date.now() + 30e3} onClose={() => open.set(false)} onVerify={() => open.set(false)} />
    </View>
  );
}
