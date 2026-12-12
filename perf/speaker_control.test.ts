import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1512 SpeakerControl: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1512" } });
  await measure(app, "1512 SpeakerControl theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
