import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2070 PublishChecklist: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2070" } });
  await measure(app, "2070 PublishChecklist mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2070 PUBLISHCHECKLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
