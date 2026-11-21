//! Decodificación acotada de formatos de imagen comunes para recursos remotos.
use std::io::Cursor;

use image::{DynamicImage, ImageFormat, ImageReader, Limits};
use thiserror::Error;

#[derive(Clone, Debug)]
pub struct ImageLimits {
    pub max_input_bytes: usize,
    pub max_width: u32,
    pub max_height: u32,
    pub max_pixels: u64,
    /// Memoria máxima que puede reservar el decodificador para una imagen.
    pub max_decoded_bytes: u64,
}

impl Default for ImageLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 2 * 1024 * 1024,
            max_width: 8_192,
            max_height: 8_192,
            max_pixels: 16_000_000,
            max_decoded_bytes: 64 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Error)]
pub enum ImageError {
    #[error("imagen supera el límite de {limit} bytes")]
    InputTooLarge { limit: usize },
    #[error("dimensiones de imagen superan los límites permitidos")]
    DimensionsTooLarge,
    #[error("imagen supera el límite de memoria decodificada de {limit} bytes")]
    DecodedTooLarge { limit: u64 },
    #[error("formato de imagen no compatible")]
    UnsupportedFormat,
    #[error("imagen inválida: {0}")]
    Decode(#[source] image::ImageError),
}

/// Detecta y decodifica PNG, JPEG, GIF o WebP sin reservar memoria por encima de los límites.
/// Los bytes deben provenir de una respuesta ya acotada por el cliente de red.
pub fn decode_image(bytes: &[u8], limits: &ImageLimits) -> Result<DynamicImage, ImageError> {
    if bytes.len() > limits.max_input_bytes {
        return Err(ImageError::InputTooLarge {
            limit: limits.max_input_bytes,
        });
    }
    let format = image::guess_format(bytes).map_err(|_| ImageError::UnsupportedFormat)?;
    if !matches!(
        format,
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Gif | ImageFormat::WebP
    ) {
        return Err(ImageError::UnsupportedFormat);
    }

    // Dimensions are read from the header first; no pixel buffer is produced here.
    let reader = ImageReader::with_format(Cursor::new(bytes), format);
    let (width, height) = reader.into_dimensions().map_err(ImageError::Decode)?;
    let pixels = u64::from(width)
        .checked_mul(u64::from(height))
        .ok_or(ImageError::DimensionsTooLarge)?;
    if width > limits.max_width || height > limits.max_height || pixels > limits.max_pixels {
        return Err(ImageError::DimensionsTooLarge);
    }
    let rgba_bytes = pixels.checked_mul(4).ok_or(ImageError::DecodedTooLarge {
        limit: limits.max_decoded_bytes,
    })?;
    if rgba_bytes > limits.max_decoded_bytes {
        return Err(ImageError::DecodedTooLarge {
            limit: limits.max_decoded_bytes,
        });
    }

    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut decoder_limits = Limits::default();
    decoder_limits.max_image_width = Some(limits.max_width);
    decoder_limits.max_image_height = Some(limits.max_height);
    decoder_limits.max_alloc = Some(limits.max_decoded_bytes);
    reader.limits(decoder_limits);
    reader.decode().map_err(ImageError::Decode)
}

#[cfg(test)]
mod tests {
    use super::{ImageError, ImageLimits, decode_image};

    // A valid 1x1 RGBA PNG; the dimensions and IHDR CRC are changed to declare a huge image.
    fn png_with_dimensions(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = vec![
            137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, b'I', b'H', b'D', b'R', 0, 0, 0, 1, 0, 0,
            0, 1, 8, 6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 13, b'I', b'D', b'A', b'T', 8, 215, 99,
            248, 207, 192, 240, 31, 0, 5, 0, 1, 255, 137, 153, 61, 29, 0, 0, 0, 0, b'I', b'E',
            b'N', b'D', 174, 66, 96, 130,
        ];
        bytes[16..20].copy_from_slice(&width.to_be_bytes());
        bytes[20..24].copy_from_slice(&height.to_be_bytes());
        let crc = crc32(&bytes[12..29]);
        bytes[29..33].copy_from_slice(&crc.to_be_bytes());
        let idat_crc = crc32(&bytes[37..54]);
        bytes[54..58].copy_from_slice(&idat_crc.to_be_bytes());
        bytes
    }

    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = !0_u32;
        for byte in bytes {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xedb8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    #[test]
    fn imagen_excesiva_se_rechaza() {
        let limits = ImageLimits {
            max_pixels: 100,
            ..ImageLimits::default()
        };
        let result = decode_image(&png_with_dimensions(20_000, 20_000), &limits);
        assert!(matches!(result, Err(ImageError::DimensionsTooLarge)));
    }

    #[test]
    fn decodifica_png_pequeno() {
        let bytes = png_with_dimensions(1, 1);
        let decoded = decode_image(&bytes, &ImageLimits::default()).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (1, 1));
    }
}
