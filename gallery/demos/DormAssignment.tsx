import { View } from "nsh";
import { DormAssignment } from "ely/education";
import { sample } from "../samples/education";

/** 1021 DormAssignment: a student's room in residence: the hall, room and move-in date, the roommates and whether they are in, a photo of the room, the move-in steps to tick, and a key to ask for a change. */
export function Demo() {
  return (
    <View class="gap-6">
      <DormAssignment facts={sample.dorm_facts} roommates={sample.roommates} statuses={[0, 3]} src={sample.photos[3]} />
      <DormAssignment facts={sample.dorm_facts} roommates={sample.roommates} statuses={[1, 0]} src={sample.photos[3]} variant="cells" />
    </View>
  );
}
