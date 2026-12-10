import { signal, View } from "nsh";
import { SessionExpired } from "ely/saas";
import { Button } from "ely/ui";
import { sample } from "../samples/saas";

/** 1063 SessionExpired: a session that timed out: a dialog over the work saying so, the password to carry on as the same person, and a key to sign out instead. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.open_session} onPress={() => open.set(true)} />
      <SessionExpired open={open()} email={sample.email} error="" loading={false} onSignOut={() => open.set(false)} onResume={() => open.set(false)} />
    </View>
  );
}
