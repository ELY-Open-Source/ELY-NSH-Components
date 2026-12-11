import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0083 EmptyState: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0083" } });
  await measure(app, "0083 EmptyState mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0083 EMPTYSTATE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
