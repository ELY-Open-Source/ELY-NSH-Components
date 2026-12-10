import { View } from "nsh";
import { TradingPermissionsCard } from "ely/finance";
import { sample } from "../samples/finance";

/** 0465 TradingPermissionsCard: what the account may trade: each permission ticked with its status, new ones requested in one go. */
export function Demo() {
  return (
    <View class="gap-6">
      <TradingPermissionsCard statuses={sample.permission_states} granted={sample.permissions_held} />
      <TradingPermissionsCard statuses={sample.permission_states} granted={sample.permissions_held} variant="list" />
    </View>
  );
}
