import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2415 ApplicationForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2415" } });
  await measure(app, "2415 ApplicationForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2415 APPLICATIONFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
