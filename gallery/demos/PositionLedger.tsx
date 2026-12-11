import { View } from "nsh";
import { PositionLedger } from "ely/energy";
import { sample } from "../samples/energy";

/** 2360 PositionLedger: the position ledger: the net position, and each product with its volume, energy and value, to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <PositionLedger net={sample.net_position} rows={sample.positions} />
      <PositionLedger net={sample.net_position} rows={sample.positions} variant="striped" />
    </View>
  );
}
