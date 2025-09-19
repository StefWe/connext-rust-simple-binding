#[repr(C)]
#[allow(non_camel_case_types)]
struct DDS_DomainParticipantFactory {
    _private: [u8; 0],
}
#[repr(C)]
#[allow(non_camel_case_types)]
struct DDS_DomainParticipant {
    _private: [u8; 0],
}
#[repr(C)]
#[allow(non_camel_case_types)]
struct DDS_DataWriter {
    _private: [u8; 0],
}
#[repr(C)]
#[allow(non_camel_case_types)]
struct DDS_OctetsDataWriter {
    _private: [u8; 0],
}
#[repr(C)]
#[allow(non_camel_case_types)]
struct DDS_InstanceHandle_t {
    _private: [u8; 0],
}
#[repr(C)]
#[allow(non_camel_case_types)]
struct DDS_DataReader {
    _private: [u8; 0],
}
#[repr(C)]
#[allow(non_camel_case_types)]
struct DDS_OctetsDataReader {
    _private: [u8; 0],
}
#[repr(C)]
#[allow(non_camel_case_types)]
struct DDS_SampleInfo {
    _private: [u8; 0],
}
#[repr(C)]
#[allow(non_camel_case_types)]
struct DDS_Octets {
    length: i32,
    value: *mut i8,
}
#[repr(C)]
#[allow(non_camel_case_types)]
struct DDS_Topic {
    _private: [u8; 0],
}
// #[repr(C)]
// #[allow(non_camel_case_types)]
// struct DDS_StatusMask {
//     _private: [u8; 0],
// }
#[repr(C)]
#[allow(non_camel_case_types)]
struct DDSTopicListener {
    _private: [u8; 0],
}
#[repr(C)]
#[allow(non_camel_case_types)]
struct DDS_TopicQos {
    _private: [u8; 0],
}

#[allow(non_camel_case_types)]
pub type DDS_StatusMask = u32;
const DDS_STATUS_MASK_NONE: DDS_StatusMask = 0;
const DDS_RETCODE_OK: i32 = 0;

extern "C" {
    fn DDS_DomainParticipantFactory_get_instance() -> *mut DDS_DomainParticipantFactory;
    fn DDS_OctetsTypeSupport_register_type(
        participant: *mut DDS_DomainParticipant,
        type_name: *const i8,
    ) -> i32;
    fn DDS_DomainParticipantFactory_register_type_support(
        DDS_DomainParticipantFactory: *mut DDS_DomainParticipantFactory,
        DDS_DomainParticipantFactory_RegisterTypeFunction: unsafe extern "C" fn(
            *mut DDS_DomainParticipant,
            *const i8,
        ) -> i32,
        type_name: *const i8,
    ) -> i32;
    fn DDS_DomainParticipantFactory_create_participant_from_config(
        factory: *mut DDS_DomainParticipantFactory,
        configuration_name: *const i8,
    ) -> *mut DDS_DomainParticipant;
    fn DDS_DomainParticipant_lookup_datawriter_by_name(
        participant: *mut DDS_DomainParticipant,
        datawriter_full_name: *const i8,
    ) -> *mut DDS_DataWriter;
    fn DDS_OctetsDataWriter_narrow(writer: *mut DDS_DataWriter) -> *mut DDS_OctetsDataWriter;
    fn DDS_Octets_new_w_size(size: i32) -> *mut DDS_Octets;
    fn DDS_OctetsDataWriter_write(
        writer: *mut DDS_OctetsDataWriter,
        instance_data: *mut DDS_Octets,
        handle: *const DDS_InstanceHandle_t,
    ) -> i32;
    fn DDS_DomainParticipant_lookup_datareader_by_name(
        participant: *mut DDS_DomainParticipant,
        datareader_full_name: *const i8,
    ) -> *mut DDS_DataReader;
    fn DDS_OctetsDataReader_narrow(writer: *mut DDS_DataReader) -> *mut DDS_OctetsDataReader;
    fn DDS_OctetsDataReader_take_next_sample(
        reader: *mut DDS_OctetsDataReader,
        received_data: *mut DDS_Octets,
        sample_info: *mut DDS_SampleInfo,
    ) -> i32;
    fn DDS_DomainParticipant_delete_contained_entities(
        participant: *mut DDS_DomainParticipant,
    ) -> i32;
    fn DDS_DomainParticipantFactory_delete_participant(
        factory: *mut DDS_DomainParticipantFactory,
        participant: *mut DDS_DomainParticipant,
    ) -> i32;
    fn DDS_DomainParticipantFactory_finalize_instance() -> i32;
    static DDS_HANDLE_NIL: DDS_InstanceHandle_t;
    fn DDS_Octets_delete(dds_octets: *mut DDS_Octets);
    fn DDS_DomainParticipant_create_topic(
        participant: *mut DDS_DomainParticipant,
        topic: *const i8, // Name for the new Topic, must not exceed 255 characters
        type_name: *const i8,
        topic_qos: *const DDS_TopicQos,
        listener: *const DDSTopicListener,
        mask: DDS_StatusMask,
    ) -> *mut DDS_Topic;
    fn DDS_OctetsTypeSupport_get_type_name() -> *const i8;

    // static DDS_TOPIC_QOS_DEFAULT: DDS_TopicQos;
    // static DDS_STATUS_MASK_NONE: DDS_StatusMask;

    //static DDS_STATUS_MASK_NONE: std::os::raw::c_uint;
    static DDS_TOPIC_QOS_DEFAULT: DDS_TopicQos;
}

pub struct DdsConstants;

impl DdsConstants {
    // pub fn status_mask_none() -> std::os::raw::c_uint {
    //     unsafe { DDS_STATUS_MASK_NONE }
    // }

    pub fn topic_qos_default() -> &'static DDS_TopicQos {
        unsafe { &DDS_TOPIC_QOS_DEFAULT }
    }
}

#[derive(Debug)]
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
            DDS_OctetsTypeSupport_register_type,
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

    let topic_name = std::ffi::CString::new("demo").unwrap();
    let new_topic = unsafe {
        DDS_DomainParticipant_create_topic(
            participant,
            topic_name.as_ptr(),
            DDS_OctetsTypeSupport_get_type_name(),
            DdsConstants::topic_qos_default(),
            std::ptr::null_mut(),
            DDS_STATUS_MASK_NONE, //DdsConstants::status_mask_none(),
        )
    };
    if new_topic.is_null() {
        return Err("Failed to create new topic".to_string());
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
                        *((*dds_octets).value.add(i)) = byte as i8;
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
                    let c_str = unsafe { std::ffi::CStr::from_ptr((*dds_octets).value) };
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
