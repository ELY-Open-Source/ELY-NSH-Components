import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0726 PutawayTask: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0726" } });
  await measure(app, "0726 PutawayTask mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0726 PUTAWAYTASK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
