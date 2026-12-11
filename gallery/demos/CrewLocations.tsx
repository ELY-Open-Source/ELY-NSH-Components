import { View } from "nsh";
import { CrewLocations } from "ely/energy";
import { sample } from "../samples/energy";

/** 2315 CrewLocations: field crews: who is out and their status, and where each is, the job and the time to arrive, a crew to send. */
export function Demo() {
  return (
    <View class="gap-6">
      <CrewLocations crews={sample.crews} statuses={[1, 2, 0, 3]} places={sample.crew_places} jobs={sample.crew_jobs} etas={sample.crew_etas} />
      <CrewLocations crews={sample.crews} statuses={[2, 2, 1, 0]} places={sample.crew_places} jobs={sample.crew_jobs} etas={sample.crew_etas} variant="roster" />
    </View>
  );
}
