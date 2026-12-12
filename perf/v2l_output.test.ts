import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1704 V2lOutput: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1704" } });
  await measure(app, "1704 V2lOutput theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
