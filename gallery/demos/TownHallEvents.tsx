import { View } from "nsh";
import { TownHallEvents } from "ely/gov";
import { sample } from "../samples/gov";

/** 2525 TownHallEvents: town hall meetings: the meetings on a timeline with date and place, and a key to say you are going to the chosen one. */
export function Demo() {
  return (
    <View class="gap-6">
      <TownHallEvents meetings={sample.meetings} dates={sample.meeting_dates} places={sample.meeting_places} going={[1]} />
      <TownHallEvents meetings={sample.meetings} dates={sample.meeting_dates} places={sample.meeting_places} going={[1]} variant="ledger" />
    </View>
  );
}
