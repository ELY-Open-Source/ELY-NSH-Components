import { signal, View } from "nsh";
import { BiometricLoginPrompt } from "ely/banking";
import { Button } from "ely/ui";
import { sample } from "../samples/banking";

/** 0577 BiometricLoginPrompt: signing in by face or fingerprint: a dialog with a spinner while it looks, a note once it fails, a passcode or cancel instead. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.biometric_open} onPress={() => open.set(true)} />
      <BiometricLoginPrompt open={open()} failed={2} onPasscode={() => open.set(false)} onCancel={() => open.set(false)} />
    </View>
  );
}
