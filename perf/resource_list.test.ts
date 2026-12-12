import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1235 ResourceList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1235" } });
  await measure(app, "1235 ResourceList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
