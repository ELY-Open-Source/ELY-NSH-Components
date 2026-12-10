import { View } from "nsh";
import { ProjectStatusBoard } from "ely/video";
import { sample } from "../samples/video";

/** 1480 ProjectStatusBoard: the projects across the stages from shoot to delivered: how many sit in each stage, and the cards to move between columns. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProjectStatusBoard projects={sample.projects} stages={sample.project_stages} />
      <ProjectStatusBoard projects={sample.projects} stages={sample.project_stages} variant="lanes" />
    </View>
  );
}
