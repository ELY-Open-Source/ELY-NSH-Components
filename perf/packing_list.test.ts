import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1831 PackingList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1831" } });
  await measure(app, "1831 PackingList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1831 PACKINGLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
