#include <array>
#include <cmath>
#include <cstdint>
#include <iomanip>
#include <iostream>

struct Resolution {
    const char* name;
    std::uint64_t width;
    std::uint64_t height;
};

int main() {
    constexpr std::uint64_t bytes_per_hypothesis = 56;
    constexpr std::uint64_t bytes_per_sparse_index = 4;
    const std::array<Resolution, 3> resolutions{{
        {"1080p", 1920, 1080},
        {"1440p", 2560, 1440},
        {"4k", 3840, 2160}
    }};
    const std::array<double, 4> active_fractions{{0.01, 0.05, 0.10, 0.25}};
    const std::array<std::uint32_t, 3> extra_modes{{1, 2, 4}};

    std::cout << std::setprecision(8)
        << "resolution,width,height,active_fraction,extra_modes_per_ambiguous_pixel,"
        << "dense_bytes,sparse_bytes,bitmap_bytes,dense_mib,sparse_mib,sparse_reduction_percent\n";

    for (const auto& resolution : resolutions) {
        const std::uint64_t pixels = resolution.width * resolution.height;
        const std::uint64_t bitmap_bytes = (pixels + 7) / 8;
        for (double active_fraction : active_fractions) {
            const std::uint64_t active_pixels =
                static_cast<std::uint64_t>(std::ceil(pixels * active_fraction));
            for (std::uint32_t extra_modes : extra_modes) {
                const std::uint64_t dense_bytes =
                    pixels * extra_modes * bytes_per_hypothesis;
                const std::uint64_t sparse_bytes = bitmap_bytes
                    + active_pixels * (bytes_per_sparse_index
                        + extra_modes * bytes_per_hypothesis);
                const double mib = 1024.0 * 1024.0;
                const double reduction = 100.0
                    * (1.0 - static_cast<double>(sparse_bytes)
                        / static_cast<double>(dense_bytes));
                std::cout << resolution.name << "," << resolution.width << ","
                    << resolution.height << "," << active_fraction << ","
                    << extra_modes << "," << dense_bytes << "," << sparse_bytes
                    << "," << bitmap_bytes << "," << dense_bytes / mib << ","
                    << sparse_bytes / mib << "," << reduction << "\n";
            }
        }
    }
}
