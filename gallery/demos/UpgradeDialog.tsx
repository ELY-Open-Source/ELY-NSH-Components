import { signal, View } from "nsh";
import { UpgradeDialog } from "ely/saas";
import { Button } from "ely/ui";
import { sample } from "../samples/saas";

/** 1105 UpgradeDialog: moving to a bigger plan: the plans to pick as cards with their prices, what is charged today and from the next bill, and a key to confirm. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.open_upgrade} onPress={() => open.set(true)} />
      <UpgradeDialog open={open()} plans={sample.upgrade_plans} prices={sample.upgrade_prices} today={sample.upgrade_today} loading={false} onClose={() => open.set(false)} onUpgrade={() => open.set(false)} />
    </View>
  );
}
