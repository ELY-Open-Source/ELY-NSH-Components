import { View } from "nsh";
import { PartyPanel } from "ely/game";
import { sample } from "../samples/game";

/** 2129 PartyPanel: the party: each member's face, presence and role, the leader marked, and keys to invite someone or leave. */
export function Demo() {
  return (
    <View class="gap-6">
      <PartyPanel members={sample.players.slice(0, 3)} roles={sample.party_roles} statuses={[0, 1, 0]} room={4} />
      <PartyPanel members={sample.players.slice(0, 4)} roles={sample.party_roles} statuses={[0, 2, 3, 0]} room={4} variant="ink" />
    </View>
  );
}
