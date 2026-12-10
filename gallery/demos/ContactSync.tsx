import { View } from "nsh";
import { ContactSync } from "ely/social";

/** 1951 ContactSync: your address book in the app: a sync switch, when it last ran, how many contacts are here, a sync-now key and a remove that asks first. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContactSync checked={true} last={Date.now() - 3600000} figures={["412", "38"]} />
      <ContactSync checked={false} last={Date.now() - 86400000 * 9} figures={["0", "0"]} variant="ink" />
    </View>
  );
}
