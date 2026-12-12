import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0998 ParentMessage: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0998" } });
  await measure(app, "0998 ParentMessage theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
