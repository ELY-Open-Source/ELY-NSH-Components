import { View } from "nsh";
import { CertificateCard } from "ely/education";
import { sample } from "../samples/education";

/** 0948 CertificateCard: proof a course was finished: the school's mark, the learner's name and the course, the date and certificate number, a code that checks it online, and keys to download or share it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CertificateCard school={sample.school} name={sample.learner} course={sample.courses[0]} facts={sample.certificate_facts} link={sample.certificate_link} />
      <CertificateCard school={sample.school} name={sample.learner} course={sample.courses[1]} facts={sample.certificate_facts} link={sample.certificate_link} variant="ruler" />
    </View>
  );
}
