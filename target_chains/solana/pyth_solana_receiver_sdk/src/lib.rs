// We can't do much about the size of `anchor_lang::error::Error`.
#![allow(clippy::result_large_err)]

#[cfg(feature = "cpi")]
use pythnet_sdk::{
    accumulators::merkle::MerklePath, hashers::keccak256_160::Keccak160,
    wire::v1::MerklePriceUpdate,
};
use {
    anchor_lang::declare_id,
    solana_program::{pubkey, pubkey::Pubkey},
};

pub mod config;
#[cfg(feature = "cpi")]
pub mod cpi;
pub mod error;
pub mod pda;
pub mod price_update;
pub mod program;

declare_id!("rec5EKMGg6MxZYaMdyBfgwp4d5rB9T1VQH5pJv5LtFJ");

pub const PYTH_PUSH_ORACLE_ID: Pubkey = pubkey!("pythWSnswVUd12oZpeFP8e9CVaEqJg25g1Vtc2biRsT");

#[cfg(feature = "cpi")]
#[derive(Debug, Clone)]
pub struct PostUpdateParams {
    pub merkle_price_update: MerklePriceUpdate,
    pub treasury_id: u8,
}

#[cfg(feature = "cpi")]
#[derive(Debug, Clone)]
pub struct PostUpdateAtomicParams {
    pub vaa: Vec<u8>,
    pub merkle_price_update: MerklePriceUpdate,
    pub treasury_id: u8,
}

#[cfg(feature = "cpi")]
#[derive(Debug, Clone)]
pub struct PostTwapUpdateParams {
    pub start_merkle_price_update: MerklePriceUpdate,
    pub end_merkle_price_update: MerklePriceUpdate,
    pub treasury_id: u8,
}

#[cfg(feature = "cpi")]
fn serialize_merkle_price_update<W: borsh::io::Write>(
    merkle_price_update: &MerklePriceUpdate,
    writer: &mut W,
) -> borsh::io::Result<()> {
    <Vec<u8> as borsh::BorshSerialize>::serialize(merkle_price_update.message.as_ref(), writer)?;
    <Vec<[u8; 20]> as borsh::BorshSerialize>::serialize(&merkle_price_update.proof.to_vec(), writer)
}

#[cfg(feature = "cpi")]
fn deserialize_merkle_price_update<R: borsh::io::Read>(
    reader: &mut R,
) -> borsh::io::Result<MerklePriceUpdate> {
    let message = <Vec<u8> as borsh::BorshDeserialize>::deserialize_reader(reader)?;
    let proof = <Vec<[u8; 20]> as borsh::BorshDeserialize>::deserialize_reader(reader)?;

    Ok(MerklePriceUpdate {
        message: message.into(),
        proof: MerklePath::<Keccak160>::new(proof),
    })
}

#[cfg(feature = "cpi")]
impl borsh::BorshSerialize for PostUpdateParams {
    fn serialize<W: borsh::io::Write>(&self, writer: &mut W) -> borsh::io::Result<()> {
        serialize_merkle_price_update(&self.merkle_price_update, writer)?;
        <u8 as borsh::BorshSerialize>::serialize(&self.treasury_id, writer)
    }
}

#[cfg(feature = "cpi")]
impl borsh::BorshDeserialize for PostUpdateParams {
    fn deserialize_reader<R: borsh::io::Read>(reader: &mut R) -> borsh::io::Result<Self> {
        Ok(Self {
            merkle_price_update: deserialize_merkle_price_update(reader)?,
            treasury_id: <u8 as borsh::BorshDeserialize>::deserialize_reader(reader)?,
        })
    }
}

#[cfg(feature = "cpi")]
impl borsh::BorshSerialize for PostUpdateAtomicParams {
    fn serialize<W: borsh::io::Write>(&self, writer: &mut W) -> borsh::io::Result<()> {
        <Vec<u8> as borsh::BorshSerialize>::serialize(&self.vaa, writer)?;
        serialize_merkle_price_update(&self.merkle_price_update, writer)?;
        <u8 as borsh::BorshSerialize>::serialize(&self.treasury_id, writer)
    }
}

#[cfg(feature = "cpi")]
impl borsh::BorshDeserialize for PostUpdateAtomicParams {
    fn deserialize_reader<R: borsh::io::Read>(reader: &mut R) -> borsh::io::Result<Self> {
        Ok(Self {
            vaa: <Vec<u8> as borsh::BorshDeserialize>::deserialize_reader(reader)?,
            merkle_price_update: deserialize_merkle_price_update(reader)?,
            treasury_id: <u8 as borsh::BorshDeserialize>::deserialize_reader(reader)?,
        })
    }
}

#[cfg(feature = "cpi")]
impl borsh::BorshSerialize for PostTwapUpdateParams {
    fn serialize<W: borsh::io::Write>(&self, writer: &mut W) -> borsh::io::Result<()> {
        serialize_merkle_price_update(&self.start_merkle_price_update, writer)?;
        serialize_merkle_price_update(&self.end_merkle_price_update, writer)?;
        <u8 as borsh::BorshSerialize>::serialize(&self.treasury_id, writer)
    }
}

#[cfg(feature = "cpi")]
impl borsh::BorshDeserialize for PostTwapUpdateParams {
    fn deserialize_reader<R: borsh::io::Read>(reader: &mut R) -> borsh::io::Result<Self> {
        Ok(Self {
            start_merkle_price_update: deserialize_merkle_price_update(reader)?,
            end_merkle_price_update: deserialize_merkle_price_update(reader)?,
            treasury_id: <u8 as borsh::BorshDeserialize>::deserialize_reader(reader)?,
        })
    }
}
