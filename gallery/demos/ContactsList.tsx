import { View } from "nsh";
import { ContactsList } from "ely/car";
import { sample } from "../samples/car";

/** 1666 ContactsList: contacts from the phone, filtered as a name is typed, a press calls. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContactsList names={sample.contacts} numbers={sample.contact_numbers} />
      <ContactsList names={sample.contacts} numbers={sample.contact_numbers} variant="index" />
    </View>
  );
}
