import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import mandelbrot_rust
from decimal import Decimal, getcontext

# 精度を高く設定 (例えば50桁)
getcontext().prec = 50

def plot_mand(x_c_str, y_c_str, width_str, resolution, n):
    # 文字列からDecimalを作成
    x_c = Decimal(x_c_str)
    y_c = Decimal(y_c_str)
    w = Decimal(width_str)
    
    # アスペクト比に合わせて高さを計算
    # height = width * 9 / 16
    h = w * Decimal(9) / Decimal(16)

    xres = int(resolution * 16 // 25)
    yres = int(resolution * 9 // 25)
    
    # 範囲計算 (Decimalで行う)
    x_min = x_c - w / Decimal(2)
    x_max = x_c + w / Decimal(2)
    y_min = y_c - h / Decimal(2)
    y_max = y_c + h / Decimal(2)

    print(f"Calculating with high precision... ({resolution}x{resolution} equivalent)")
    print(f"X range: {x_min} ... {x_max}")
    
    # Rustには文字列として渡す (Rust側でBigFloatにパースされる)
    mesh = mandelbrot_rust.calculate_mandelbrot(
        str(x_min), str(x_max), str(y_min), str(y_max), xres, yres, n
    )
    print("Done.")

    fig = plt.figure(dpi=600)
    plt.axis('off')
    
    # 表示用 extent (imshow用にfloatに戻すが、描画結果自体は高精度のもの)
    plt.imshow(mesh, cmap="jet", extent=[float(x_min), float(x_max), float(y_min), float(y_max)])
    fig.tight_layout()
    return fig


if __name__ == "__main__":
    fig = plot_mand("0", "0", 4.4, 4000, 2000)
    fig.savefig("mandelbrot_high_prec.png", bbox_inches='tight')