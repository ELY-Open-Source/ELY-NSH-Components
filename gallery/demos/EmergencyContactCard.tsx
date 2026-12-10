import { View } from "nsh";
import { EmergencyContactCard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0832 EmergencyContactCard: who to call in an emergency: their photo, name and relation, their phone number, and keys to call, message or change them. */
export function Demo() {
  return (
    <View class="gap-6">
      <EmergencyContactCard name={sample.contact} relation={sample.relations[1]} phone={sample.contact_phone} src={sample.photos[3]} />
      <EmergencyContactCard name={sample.contact} relation={sample.relations[1]} phone={sample.contact_phone} variant="hover" />
    </View>
  );
}
