import { View } from "nsh";
import { CourseCard } from "ely/education";
import { sample } from "../samples/education";

/** 0931 CourseCard: one course on a shelf: its cover, title and summary, who teaches it and how long it runs, its level on a tag, how far the learner has got, and a key to enrol or continue. */
export function Demo() {
  return (
    <View class="gap-6">
      <CourseCard title={sample.courses[0]} summary={sample.course_summaries[0]} teacher={sample.course_teachers[0]} src={sample.photos[2]} level={sample.levels[0]} progress={0} />
      <CourseCard title={sample.courses[1]} summary={sample.course_summaries[1]} teacher={sample.course_teachers[1]} src={sample.photos[3]} level={sample.levels[1]} progress={45} variant="ink" />
    </View>
  );
}
