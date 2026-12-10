import { View } from "nsh";
import { TurnByTurnCluster } from "ely/car";
import { sample } from "../samples/car";

/** 1630 TurnByTurnCluster: the next turn in the cluster: the arrow, the distance in big type, the street, and a bar that empties as the turn nears. */
export function Demo() {
  return (
    <View class="gap-6">
      <TurnByTurnCluster street={sample.turn_street} metres={250} from={800} />
      <TurnByTurnCluster street={sample.turn_street} metres={60} from={800} variant="scan" />
    </View>
  );
}
