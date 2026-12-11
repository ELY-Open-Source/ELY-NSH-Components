import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1844 ChatHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1844" } });
  await measure(app, "1844 ChatHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1844 CHATHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
