import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2202 BatchProgress: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2202" } });
  await measure(app, "2202 BatchProgress mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2202 BATCHPROGRESS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
