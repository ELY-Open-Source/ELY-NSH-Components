import { View } from "nsh";
import { LobbyScreen } from "ely/game";
import { sample } from "../samples/game";

/** 2128 LobbyScreen: the lobby before a match: who is in it and how many are ready, the mode and map, a ready key for everyone and a start key for the host. */
export function Demo() {
  return (
    <View class="gap-6">
      <LobbyScreen players={sample.players} ready={3} maps={sample.maps} map={1} host />
      <LobbyScreen players={sample.players} ready={1} mode={2} maps={sample.maps} variant="row" />
    </View>
  );
}
