import { signal, View } from "nsh";
import { WelcomeModal } from "ely/saas";
import { Button } from "ely/ui";
import { sample } from "../samples/saas";

/** 1059 WelcomeModal: the first look after signing up: a dialog greeting the person by name over a picture, with a few first moves to pick from. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.open_welcome} onPress={() => open.set(true)} />
      <WelcomeModal open={open()} name={sample.first_name} src={sample.photos[0]} onClose={() => open.set(false)} onPick={() => open.set(false)} />
    </View>
  );
}
