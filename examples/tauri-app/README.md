# Play Games example

A minimal Vite + TypeScript app that calls every function of `tauri-plugin-play-games-services-api`.

```sh
cd guest-js && pnpm install && pnpm build && cd ../examples/tauri-app
pnpm install
pnpm tauri android init
```

Then, in `src-tauri/gen/android/app/src/main`:

- add `res/values/game_services.xml` with your Play Games project ID:

  ```xml
  <resources>
      <string name="game_services_project_id" translatable="false">123456789012</string>
  </resources>
  ```

- add inside `<application>` of `AndroidManifest.xml`:

  ```xml
  <meta-data android:name="com.google.android.gms.games.APP_ID"
             android:value="@string/game_services_project_id" />
  ```

Change `identifier` in `src-tauri/tauri.conf.json` to the package name registered in Play Console,
add an Android credential with your debug key's SHA-1 (see the main README), sign in on the device
with a tester account, and run:

```sh
pnpm tauri android dev
```

Without a project ID the app still runs; the log shows `configured: false`.
