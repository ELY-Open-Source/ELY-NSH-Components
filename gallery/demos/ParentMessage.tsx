import { View } from "nsh";
import { ParentMessage } from "ely/education";
import { sample } from "../samples/education";

/** 0998 ParentMessage: writing to a student's family: who it goes to and about whom, a template to start from, the message, whether to ask for a reply, and a key that sends it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ParentMessage guardian={sample.guardian} student={sample.spot_name} />
      <ParentMessage guardian={sample.guardian} student={sample.spot_name} variant="quiet" />
    </View>
  );
}
