import { View } from "nsh";
import { CourseCatalog } from "ely/education";
import { sample } from "../samples/education";

/** 0932 CourseCatalog: every course on offer: a search over titles, topic chips that narrow the shelf, the count found, and the matching courses as cards that open their page. */
export function Demo() {
  return (
    <View class="gap-6">
      <CourseCatalog courses={sample.courses} topics={sample.course_topics} details={sample.course_details} />
      <CourseCatalog courses={sample.courses} topics={sample.course_topics} details={sample.course_details} variant="masonry" />
    </View>
  );
}
