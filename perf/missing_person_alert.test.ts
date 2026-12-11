import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2500 MissingPersonAlert: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2500" } });
  await measure(app, "2500 MissingPersonAlert mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2500 MISSINGPERSONALERT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
