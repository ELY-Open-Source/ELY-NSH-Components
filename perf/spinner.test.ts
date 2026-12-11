import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0076 Spinner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0076" } });
  await measure(app, "0076 Spinner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0076 SPINNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
