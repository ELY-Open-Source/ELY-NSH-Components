import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1176 ReleaseNotes: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1176" } });
  await measure(app, "1176 ReleaseNotes theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
