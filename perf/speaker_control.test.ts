import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1512 SpeakerControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1512" } });
  await measure(app, "1512 SpeakerControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1512 SPEAKERCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
