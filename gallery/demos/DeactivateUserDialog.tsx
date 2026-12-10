import { signal, View } from "nsh";
import { DeactivateUserDialog } from "ely/saas";
import { Button } from "ely/ui";
import { sample } from "../samples/saas";

/** 1099 DeactivateUserDialog: deactivating a member: what it does, who receives their work, a tick to confirm, and a key held down to carry it out. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.open_deactivate} onPress={() => open.set(true)} />
      <DeactivateUserDialog open={open()} name={sample.people[1]} people={sample.people} onCancel={() => open.set(false)} onDeactivate={() => open.set(false)} />
    </View>
  );
}
