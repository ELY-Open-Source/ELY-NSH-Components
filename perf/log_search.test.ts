import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1199 LogSearch: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1199" } });
  await measure(app, "1199 LogSearch theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
