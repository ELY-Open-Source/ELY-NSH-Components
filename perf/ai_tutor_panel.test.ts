import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1044 AiTutorPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1044" } });
  await measure(app, "1044 AiTutorPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1044 AITUTORPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
