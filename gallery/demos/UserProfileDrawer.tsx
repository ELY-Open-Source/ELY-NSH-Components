import { signal, View } from "nsh";
import { UserProfileDrawer } from "ely/saas";
import { Button } from "ely/ui";
import { sample } from "../samples/saas";

/** 1089 UserProfileDrawer: a member's profile in a side drawer: their card with presence, their email, role, join date and last activity, a role menu, and a key to deactivate. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.open_profile} onPress={() => open.set(true)} />
      <UserProfileDrawer open={open()} name={sample.people[0]} src="" facts={sample.profile_facts} role={1} presence={0} onClose={() => open.set(false)} />
    </View>
  );
}
