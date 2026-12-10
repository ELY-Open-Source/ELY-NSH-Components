import { View } from "nsh";
import { TripCollaborators } from "ely/travel";
import { sample } from "../samples/travel";

/** 1839 TripCollaborators: who plans the trip together: each person with a status square, and the invite to add more by address with a role. */
export function Demo() {
  return (
    <View class="gap-6">
      <TripCollaborators names={sample.collaborators} statuses={sample.collaborator_states} variant="inline" />
      <TripCollaborators names={sample.collaborators} statuses={[0, 0, 3]} variant="inline" />
    </View>
  );
}
