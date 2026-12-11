import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0618 CollectionRow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0618" } });
  await measure(app, "0618 CollectionRow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0618 COLLECTIONROW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
