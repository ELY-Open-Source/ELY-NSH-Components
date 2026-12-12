import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2342 PcsControl: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2342" } });
  await measure(app, "2342 PcsControl theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
