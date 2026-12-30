package io.github.carlomicieli.rustyshed

import android.graphics.Color
import android.os.Bundle
import android.view.View
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    // Light icons, as what is behind them is dark in both themes
    val barStyle = SystemBarStyle.dark(Color.TRANSPARENT)
    enableEdgeToEdge(barStyle, barStyle)
    super.onCreate(savedInstanceState)
    keepClearOfSystemBars(findViewById(android.R.id.content))
  }

  /**
   * Keeps the page out of the system bars, the camera and the keyboard.
   *
   * Android 15 always draws the app behind them, and only recent versions of the WebView tell the
   * page about it with `safe-area-inset-*`.
   */
  private fun keepClearOfSystemBars(content: View) {
    content.setBackgroundColor(Color.parseColor("#17120E"))
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, windowInsets ->
      val insets = windowInsets.getInsets(
        WindowInsetsCompat.Type.systemBars() or
          WindowInsetsCompat.Type.displayCutout() or
          WindowInsetsCompat.Type.ime()
      )
      view.setPadding(insets.left, insets.top, insets.right, insets.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }
}
