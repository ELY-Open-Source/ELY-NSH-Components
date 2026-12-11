import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2027 CollabInvite: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2027" } });
  await measure(app, "2027 CollabInvite mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2027 COLLABINVITE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
