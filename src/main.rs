#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(improper_ctypes)]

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
            let datareader_name = std::ffi::CString::new("MySubscriber::MyReader").unwrap();
            let datareader = unsafe {
                DDS_OctetsDataReader_narrow(DDS_DomainParticipant_lookup_datareader_by_name(
                    participant,
                    datareader_name.as_ptr(),
                ))
            };
            if datareader.is_null() {
                return Err("Failed to lookup DataReader".to_string());
            }

            loop {
                /* We dont want to replicate DDS_SampleInfo, lets reserve enough memory for it */
                let unused_sample_info = [0u8; 4096];
                let retcode = unsafe {
                    DDS_OctetsDataReader_take_next_sample(
                        datareader,
                        dds_octets,
                        &unused_sample_info as *const u8 as *mut DDS_SampleInfo,
                    )
                };
                if retcode == DDS_RETCODE_OK {
                    let c_str =
                        unsafe { std::ffi::CStr::from_ptr((*dds_octets).value as *const i8) };
                    let str_slice = c_str.to_str().unwrap();
                    println!("Sample received: {}", str_slice);
                }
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
