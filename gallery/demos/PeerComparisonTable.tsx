import { View } from "nsh";
import { PeerComparisonTable } from "ely/finance";
import { sample } from "../samples/finance";

/** 0425 PeerComparisonTable: a company beside its peers metric by metric, the subject column marked; a press focuses another peer. */
export function Demo() {
  return (
    <View class="gap-6">
      <PeerComparisonTable peers={sample.peers} values={sample.peer_values} />
      <PeerComparisonTable peers={sample.peers} values={sample.peer_values} value={2} variant="columns" />
    </View>
  );
}
