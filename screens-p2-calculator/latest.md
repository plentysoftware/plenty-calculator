# screens-p2-calculator: success

- commit: 5b9ac0e867f6ef274df11061f153048f8ae313ec
- ref: p2-calculator
- run: https://github.com/plentysoftware/plenty-calculator/actions/runs/47628696122
- time: 2026-12-06T09:33:10Z

## Errors
```
```
## End of the log
```
w: file:///home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/commons/src/main/kotlin/org/plentysoftware/sync/SyncCore.kt:284:33 Unnecessary non-null assertion (!!) on a non-null receiver of type 'Pair<String, FileRef>'.
w: file:///home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/commons/src/main/kotlin/org/plentysoftware/theme/PlentyRegion.kt:84:45 'constructor(p0: String!, p1: String!): Locale' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/commons/src/main/kotlin/org/plentysoftware/ui/PlentyUi.kt:390:30 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:155:16 'var statusBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:156:16 'var navigationBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:344:20 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:366:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:426:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.

> Task :plenty-apps:commons:compileDebugJavaWithJavac
> Task :plenty-apps:commons:compressDebugJavaRes
> Task :plenty-apps:commons:bundleLibCompileToJarDebug
> Task :plenty-apps:commons:bundleLibRuntimeToDirDebug

> Task :app:compileFossDebugKotlin
w: file:///home/runner/work/plenty-calculator/plenty-calculator/app/src/main/kotlin/org/plentysoftware/calculator/CalcFormat.kt:31:19 'constructor(p0: String!, p1: String!): Locale' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calculator/plenty-calculator/app/src/main/kotlin/org/plentysoftware/calculator/CalcUi.kt:267:70 'constructor(p0: String!, p1: String!): Locale' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calculator/plenty-calculator/app/src/main/kotlin/org/plentysoftware/calculator/MainActivity.kt:291:26 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calculator/plenty-calculator/app/src/main/kotlin/org/plentysoftware/calculator/MainActivity.kt:778:20 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-calculator/plenty-calculator/app/src/main/kotlin/org/plentysoftware/calculator/ToolScreens.kt:89:19 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.

> Task :app:compileFossDebugJavaWithJavac
> Task :app:compressFossDebugJavaRes
> Task :app:mergeFossDebugJavaResource
> Task :app:dexBuilderFossDebug
> Task :app:mergeProjectDexFossDebug
> Task :app:mergeLibDexFossDebug
> Task :app:packageFossDebug
> Task :app:createFossDebugApkListingFileRedirect
> Task :app:assembleFossDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run-1796547901397.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-calculator/plenty-calculator/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 2m 36s
62 actionable tasks: 62 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
/home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/tools/screens.py:552: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  n = find(name, clickable_only=True) or n
/home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/tools/screens.py:552: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  n = find(name, clickable_only=True) or n
/home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/tools/screens.py:552: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  n = find(name, clickable_only=True) or n
/home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/tools/screens.py:396: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  tap(find(name) or n)          # change it back
/home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/tools/screens.py:396: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  tap(find(name) or n)          # change it back
/home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/tools/screens.py:396: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  tap(find(name) or n)          # change it back
/home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/tools/screens.py:396: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  tap(find(name) or n)          # change it back
/home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/tools/screens.py:552: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  n = find(name, clickable_only=True) or n
/home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/tools/screens.py:552: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  n = find(name, clickable_only=True) or n
/home/runner/work/plenty-calculator/plenty-calculator/plenty-apps/tools/screens.py:552: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  n = find(name, clickable_only=True) or n
Screen: normal, 1080x2400

## light

- light: main screen: opened ( )
- light: tab 0: opened AC
- light: tab .: opened AC
- Settings > Your data: opened a new screen or dialog
- Settings > Your data > Choose what to export: opened a new screen or dialog
- Settings > Your data > About Choose what to export: opened a new screen or dialog
- Settings > Your data > Choose what to import: opened another app (com.google.android.documentsui)
- Settings > Your data > About Choose what to import: opened a new screen or dialog
- Settings > Your data > Move to a new phone: opened a new screen or dialog
- Settings > Your data > About Move to a new phone: opened a new screen or dialog
- Settings > Your data > What's stored: opened a new screen or dialog
- Settings > Your data > About What's stored: opened a new screen or dialog
- Settings > Recycle bin: opened a new screen or dialog
- Settings > Numbers and keys: opened a new screen or dialog
- Settings > Numbers and keys > Angles, Degrees: opened a new screen or dialog
- Settings > Numbers and keys > About Angles: opened a new screen or dialog
- Settings > Numbers and keys > Decimal places, Auto: opened a new screen or dialog
- Settings > Numbers and keys > About Decimal places: opened a new screen or dialog
- Settings > Numbers and keys > Commas in big numbers: changed something on the page
- Settings > Numbers and keys > About Commas in big numbers: opened a new screen or dialog
- Settings > Numbers and keys > Answers as fractions: changed something on the page
- Settings > Numbers and keys > About Answers as fractions: opened a new screen or dialog
- Settings > Numbers and keys > Open in, Where I left off: opened a new screen or dialog
- Settings > Numbers and keys > About Open in: opened a new screen or dialog
- Settings > Numbers and keys > Vibrate on each key: changed something on the page
- Settings > Numbers and keys > About Vibrate on each key: opened a new screen or dialog
- Settings > Numbers and keys > Keep history: changed something on the page
- Settings > Numbers and keys > About Keep history: opened a new screen or dialog
- Settings > Converter: opened a new screen or dialog
- Settings > Converter > Currency rates: opened a new screen or dialog

## dark (true black)

- dark (true black): main screen: opened ( )
- dark (true black): tab 0: opened AC
- dark (true black): tab .: opened AC
- Settings > Your data: opened a new screen or dialog
- Settings > Recycle bin: opened a new screen or dialog
- Settings > Numbers and keys: opened a new screen or dialog
- Settings > Converter: opened a new screen or dialog
- Settings > Tools: opened a new screen or dialog
- Settings > Permissions: opened a new screen or dialog
- Settings > Make it yours: opened a new screen or dialog
- Settings > Accessibility: opened a new screen or dialog
- Settings > Language and region: opened a new screen or dialog
- Settings > Format: opened a new screen or dialog
- Settings > Privacy and security: opened a new screen or dialog
- Settings > Help: opened another app (com.android.chrome)
- Settings > About: opened a new screen or dialog

## The icon on the home screen

0 problems
```
