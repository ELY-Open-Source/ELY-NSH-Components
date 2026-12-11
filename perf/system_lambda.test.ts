import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2316 SystemLambda: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2316" } });
  await measure(app, "2316 SystemLambda mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2316 SYSTEMLAMBDA");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
