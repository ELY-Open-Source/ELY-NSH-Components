import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1215 RumVitals: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1215" } });
  await measure(app, "1215 RumVitals mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1215 RUMVITALS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
