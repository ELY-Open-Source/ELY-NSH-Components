import { View } from "nsh";
import { StudentIdCard } from "ely/education";
import { sample } from "../samples/education";

/** 1022 StudentIdCard: a student's ID on screen: the school, the photo, name and number, the programme and expiry, a lamp showing it is valid, the barcode for doors and loans, and a key to add it to a wallet. */
export function Demo() {
  return (
    <View class="gap-6">
      <StudentIdCard school={sample.school} name={sample.spot_name} number="S2026-0713" src={sample.photos[0]} facts={sample.id_facts} lit={true} />
      <StudentIdCard school={sample.school} name={sample.spot_name} number="S2026-0713" src="" facts={sample.id_facts} lit={false} variant="ruled" />
    </View>
  );
}
