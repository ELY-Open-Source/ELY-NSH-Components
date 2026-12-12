import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1232 IndexAdvisor: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1232" } });
  await measure(app, "1232 IndexAdvisor theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
