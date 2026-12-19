use crate::{output::Output, utils::Utils};
use anyhow::Error as AnyhowError;
use derive_more::From;
use futures::{Sink, SinkExt, StreamExt};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    io::Error as IoError,
    path::Path,
    pin::Pin,
    task::{Context, Poll},
};
use tokio::net::UnixStream;
use tokio_util::codec::{Framed, LengthDelimitedCodec};

pub trait Request: Sized {
    type Response: DeserializeOwned + Serialize = ();
    type Serialized: From<Self> + Serialize;
}

#[derive(From)]
pub struct Socket {
    frames: Framed<UnixStream, LengthDelimitedCodec>,
}

impl Socket {
    pub async fn connect(filepath: &Path) -> Result<Self, IoError> {
        UnixStream::connect(filepath).await?.convert::<Self>().ok()
    }

    pub async fn recv<T: DeserializeOwned>(&mut self) -> Output<T, AnyhowError> {
        self.frames.next().await??.to_value_from_rmp_slice::<T>()?.into()
    }

    pub async fn exchange<X: Serialize, Y: DeserializeOwned>(&mut self, input: impl Into<X>) -> Result<Y, AnyhowError> {
        self.send(input.into()).await?;

        self.recv().await.into_option().check_next()?
    }

    pub async fn request<T: Request>(&mut self, request: T) -> Result<T::Response, AnyhowError> {
        self.exchange::<T::Serialized, T::Response>(request).await
    }

    pub async fn respond_with<T: Request>(&mut self, response: &T::Response) -> Result<(), AnyhowError> {
        self.send(response).await
    }

    pub async fn serialize<T: Request>(&mut self, request: T) -> Result<(), AnyhowError> {
        let request = request.convert::<T::Serialized>();

        self.send(request).await
    }
}

impl From<UnixStream> for Socket {
    fn from(unix_stream: UnixStream) -> Self {
        unix_stream.into_length_delimited_frames().into()
    }
}

impl<T: Serialize> Sink<T> for Socket {
    type Error = AnyhowError;

    fn poll_ready(mut self: Pin<&mut Self>, context: &mut Context) -> Poll<Result<(), Self::Error>> {
        SinkExt::<&[u8]>::poll_ready_unpin(&mut self.frames, context).map_err(Self::Error::from)
    }

    fn start_send(mut self: Pin<&mut Self>, item: T) -> Result<(), Self::Error> {
        self.frames.start_send_unpin(item.to_rmp_bytes()?.as_slice())?.ok()
    }

    fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context) -> Poll<Result<(), Self::Error>> {
        SinkExt::<&[u8]>::poll_flush_unpin(&mut self.frames, context).map_err(Self::Error::from)
    }

    fn poll_close(mut self: Pin<&mut Self>, context: &mut Context) -> Poll<Result<(), Self::Error>> {
        SinkExt::<&[u8]>::poll_close_unpin(&mut self.frames, context).map_err(Self::Error::from)
    }
}
