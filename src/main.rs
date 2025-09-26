#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(improper_ctypes)]

use std::thread;
use std::time::Duration;

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

enum Mode {
    Publisher,
    Subscriber,
}

fn usage(appname: &str) {
    eprintln!("Usage: {appname} <pub|sub>");
}

fn main() -> Result<(), String> {
    let mode = {
        let args: Vec<String> = std::env::args().collect();
        if args.len() < 2 {
            usage(&args[0]);
            return Err("Invalid arguments".to_string());
        }
        match args[1].as_str() {
            "pub" => Mode::Publisher,
            "sub" => Mode::Subscriber,
            _ => {
                usage(&args[0]);
                return Err("Invalid mode".to_string());
            }
        }
    };

    let factory = unsafe { DDS_DomainParticipantFactory_get_instance() };
    if factory.is_null() {
        return Err("Failed to get DomainParticipantFactory instance".to_string());
    }

    let type_name = std::ffi::CString::new("DDS_Octets").unwrap();
    let retcode = unsafe {
        DDS_DomainParticipantFactory_register_type_support(
            factory,
            Some(DDS_OctetsTypeSupport_register_type),
            type_name.as_ptr(),
        )
    };
    if retcode != DDS_RETCODE_OK {
        return Err(format!("Failed to register type: {retcode}"));
    }

    let participant_name = std::ffi::CString::new("MyParticipantLibrary::MyParticipant").unwrap();
    let participant = unsafe {
        DDS_DomainParticipantFactory_create_participant_from_config(
            factory,
            participant_name.as_ptr(),
        )
    };
    if participant.is_null() {
        return Err("Failed to create DomainParticipant".to_string());
    }

    let dds_octets = unsafe { DDS_Octets_new_w_size(128) };
    if dds_octets.is_null() {
        return Err("Failed to create DDS_Octets Sample".to_string());
    }

    match mode {
        Mode::Publisher => {
            let datawriter_name = std::ffi::CString::new("MyPublisher::MyWriter").unwrap();
            let datawriter = unsafe {
                DDS_OctetsDataWriter_narrow(DDS_DomainParticipant_lookup_datawriter_by_name(
                    participant,
                    datawriter_name.as_ptr(),
                ))
            };
            if datawriter.is_null() {
                return Err("Failed to lookup DataWriter".to_string());
            }

            for idx in 1..=10 {
                let msg = format!("Hello world, I said {idx} times");
                for (i, &byte) in msg.as_bytes().iter().enumerate() {
                    unsafe {
                        (*dds_octets).length += 1;
                        *((*dds_octets).value.add(i)) = byte;
                    }
                }

                let retcode =
                    unsafe { DDS_OctetsDataWriter_write(datawriter, dds_octets, &DDS_HANDLE_NIL) };
                if retcode != DDS_RETCODE_OK {
                    return Err(format!("Failed to write sample: {retcode}"));
                }
                println!("Sample sent: {msg}");

                std::thread::sleep(std::time::Duration::from_secs(2));
            }
        }
        Mode::Subscriber => {
            let subscriber = unsafe {
                DDS_DomainParticipant_create_subscriber(
                    participant,
                    &DDS_SUBSCRIBER_QOS_DEFAULT,
                    std::ptr::null_mut(),
                    0,
                )
            };
            if subscriber.is_null() {
                return Err("Failed to create subscriber".to_string());
            }

            let listener = DDS_DataReaderListener {
                as_listener: DDS_Listener {
                    listener_data: std::ptr::null_mut(),
                },
                on_requested_deadline_missed: None,
                on_requested_incompatible_qos: None,
                on_sample_rejected: None,
                on_liveliness_changed: None,
                on_data_available: Some(on_data_available),
                on_subscription_matched: None,
                on_sample_lost: None,
            };

            let topic_name = std::ffi::CString::new("MyTopic").unwrap();
            let reader = unsafe {
                DDS_OctetsDataReader_narrow(DDS_Subscriber_create_datareader(
                    subscriber,
                    DDS_DomainParticipant_lookup_topicdescription(participant, topic_name.as_ptr()),
                    &DDS_DATAREADER_QOS_DEFAULT,
                    &listener,
                    DDS_DATA_AVAILABLE_STATUS,
                ))
            };
            if reader.is_null() {
                return Err("Failed to create DDS_OctetsDataReader".to_string());
            }

            loop {
                thread::sleep(Duration::from_millis(100));
            }
        }
    }

    // Teardown
    {
        unsafe { DDS_Octets_delete(dds_octets) };

        let retcode = unsafe { DDS_DomainParticipant_delete_contained_entities(participant) };
        if retcode != DDS_RETCODE_OK {
            return Err(format!("Failed to delete contained entities: {retcode}"));
        }

        let retcode =
            unsafe { DDS_DomainParticipantFactory_delete_participant(factory, participant) };
        if retcode != DDS_RETCODE_OK {
            return Err(format!("Failed to delete participant: {retcode}"));
        }

        let retcode = unsafe { DDS_DomainParticipantFactory_finalize_instance() };
        if retcode != DDS_RETCODE_OK {
            return Err(format!("Failed to finalize participant factory: {retcode}"));
        }
    }

    Ok(())
}

extern "C" fn on_data_available(
    listener_data: *mut ::std::os::raw::c_void,
    reader: *mut DDS_DataReader,
) {
    let reader = unsafe { DDS_OctetsDataReader_narrow(reader) };
    if reader.is_null() {
        println!("Failed to create DDS_OctetsDataReader");
        return;
    }

    let mut dds_octets: DDS_Octets = unsafe { std::mem::zeroed() };
    dds_octets.value = std::ptr::null_mut();
    dds_octets.length = 0;

    let mut sample_info: DDS_SampleInfo = unsafe { std::mem::zeroed() };
    let retcode =
        unsafe { DDS_OctetsDataReader_take_next_sample(reader, &mut dds_octets, &mut sample_info) };

    if retcode == DDS_RETCODE_OK && sample_info.valid_data != 0 {
        println!("dds_octets.length: {}", dds_octets.length);
        let data =
            unsafe { std::slice::from_raw_parts(dds_octets.value, dds_octets.length as usize) };
        // If you expect a string:
        if let Ok(str_slice) = std::str::from_utf8(data) {
            println!("Callback function received: {}", str_slice);
        } else {
            println!("Received non-UTF8 octets: {:?}", data);
        }
    }

    // After processing the sample:
    if dds_octets.value.is_null() {
        unsafe { DDS_OctetBuffer_free(dds_octets.value) };
    }
    dds_octets.value = std::ptr::null_mut();
    dds_octets.length = 0;
}
