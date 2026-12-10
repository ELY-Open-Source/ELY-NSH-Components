import { View } from "nsh";
import { ClanPanel } from "ely/game";
import { sample } from "../samples/game";

/** 2145 ClanPanel: a clan: its mark and tag, its creed, members online of all, the roster by rank, and keys to invite or leave. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClanPanel name={sample.clans[0]} tag="FEN" creed={sample.creeds[0]} rows={sample.clan_rows} online={4} />
      <ClanPanel name={sample.clans[1]} tag="ASH" creed={sample.creeds[1]} rows={sample.clan_rows} online={1} variant="ledger" />
    </View>
  );
}
