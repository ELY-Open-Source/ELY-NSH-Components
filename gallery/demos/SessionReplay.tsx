import { View } from "nsh";
import { SessionReplay } from "ely/ai";
import { sample } from "../samples/ai";

/** 2636 SessionReplay: replaying a session: the messages up to the moment picked, and a rail to seek through the session by its chapters. */
export function Demo() {
  return (
    <View class="gap-6">
      <SessionReplay authors={sample.replay_authors} messages={sample.replay_messages} stamps={[2, 9, 15, 31, 44]} chapters={sample.replay_chapters} marks={[0, 14, 30]} duration={52} />
      <SessionReplay authors={sample.replay_authors} messages={sample.replay_messages} stamps={[2, 9, 15, 31, 44]} chapters={sample.replay_chapters} marks={[0, 14, 30]} duration={52} variant="rail" />
    </View>
  );
}
