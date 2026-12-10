import { View } from "nsh";
import { TechnicianDispatch } from "ely/industry";
import { sample } from "../samples/industry";

/** 2214 TechnicianDispatch: sending a technician: who is on shift and free, the open jobs with their places, and a key to assign the chosen technician to the chosen job. */
export function Demo() {
  return (
    <View class="gap-6">
      <TechnicianDispatch technicians={sample.techs} statuses={[0, 2, 0, 1, 3]} jobs={sample.jobs} places={sample.job_places} />
      <TechnicianDispatch technicians={sample.techs} statuses={[2, 2, 0, 0, 3]} jobs={sample.jobs} places={sample.job_places} variant="card" />
    </View>
  );
}
