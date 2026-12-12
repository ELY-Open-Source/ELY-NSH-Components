import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2506 SafetyAnnouncement: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2506" } });
  await measure(app, "2506 SafetyAnnouncement theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
