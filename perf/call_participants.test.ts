import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1930 CallParticipants: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1930" } });
  await measure(app, "1930 CallParticipants mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1930 CALLPARTICIPANTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
